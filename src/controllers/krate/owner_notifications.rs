use crate::email::EmailMessage;
use crate::models::OwnerKind;
use crate::schema::{crate_owners, emails, users};
use crate::server::ServerContext;
use crate::worker::jobs::SendEmail;
use crates_io_worker::BackgroundJob;
use diesel::prelude::*;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use lettre::Address;
use minijinja::context;
use tracing::warn;

/// An owner that was just added to a crate.
#[derive(Debug, Clone, Copy)]
pub enum AddedOwner<'a> {
    /// A user who accepted an ownership invitation.
    User { id: i32, username: &'a str },
    /// A team, which becomes an owner without an invitation.
    Team { login: &'a str },
}

/// Enqueues emails that tell the user owners of a crate about a new owner.
///
/// The new owner is not notified. Owners without a verified email address are
/// skipped. `added_by` is the username of the owner who invited the user or
/// added the team.
///
/// This should run in the transaction that adds the owner, so that an owner is
/// never added without the notifications being enqueued.
pub async fn enqueue_owner_added_emails(
    ctx: &ServerContext,
    mut conn: &AsyncPgConnection,
    crate_id: i32,
    crate_name: &str,
    added_by: &str,
    added_owner: AddedOwner<'_>,
) -> QueryResult<()> {
    let (kind, new_owner, new_user_id) = match added_owner {
        AddedOwner::User { id, username } => ("user", username, Some(id)),
        AddedOwner::Team { login } => ("team", login, None),
    };

    let recipients = crate_owners::table
        .filter(crate_owners::deleted.eq(false))
        .filter(crate_owners::owner_kind.eq(OwnerKind::User))
        .filter(crate_owners::crate_id.eq(crate_id))
        .inner_join(users::table)
        .inner_join(emails::table.on(users::id.eq(emails::user_id)))
        .filter(emails::verified.eq(true))
        .order(users::id)
        .select((users::id, users::username, emails::email))
        .load::<(i32, String, String)>(&mut conn)
        .await?;

    for (user_id, recipient, email_address) in recipients {
        if Some(user_id) == new_user_id {
            continue;
        }

        let address = match email_address.parse::<Address>() {
            Ok(address) => address,
            Err(error) => {
                warn!("Skipping owner notification for user {user_id}: {error}");
                continue;
            }
        };

        let email = EmailMessage::from_template(
            "owner_added",
            context! {
                recipient,
                kind,
                new_owner,
                added_by,
                crate_name,
                domain => &ctx.emails.domain,
            },
        );

        match email {
            Ok(email) => {
                SendEmail::new(address, email).enqueue(conn).await?;
            }
            Err(error) => warn!("Failed to render owner notification email template: {error}"),
        }
    }

    Ok(())
}
