<script lang="ts">
  import { onMount } from 'svelte';
  import { navigating, page } from '$app/state';
  import { createClient } from '@crates-io/api-client';

  import favicon from '#lib/assets/cargo.png?w=48&format=png&quality=80&imagetools';
  import appleTouchIcon from '#lib/assets/cargo.png?w=180&format=png&quality=80&imagetools';
  import ChristmasFooter from '#lib/christmas/ChristmasFooter.svelte';
  import ChristmasHeader from '#lib/christmas/ChristmasHeader.svelte';
  import ChristmasSnow from '#lib/christmas/ChristmasSnow.svelte';
  import { ColorSchemeState, setColorScheme } from '#lib/color-scheme.svelte.ts';
  import Footer from '#lib/components/Footer.svelte';
  import Header from '#lib/components/Header.svelte';
  import NotificationContainer from '#lib/components/notifications/NotificationContainer.svelte';
  import ProgressBar from '#lib/components/ProgressBar.svelte';
  import DismissedBannerMessages from '#lib/dismissed-banner-messages.svelte.ts';
  import { NotificationsState, setNotifications } from '#lib/notifications.svelte.ts';
  import { PageTitleState, setPageTitle } from '#lib/page-title.svelte.ts';
  import { ProgressState, setProgressContext } from '#lib/progress.svelte.ts';
  import { SearchFormContext, setSearchFormContext } from '#lib/search-form.svelte.ts';
  import { SessionState, setSession } from '#lib/utils/session.svelte.ts';

  import 'virtual:uno.css';
  import '#lib/css/global.css';

  let { children, data } = $props();

  let isIndex = $derived(page.route.id === '/');
  let isSignupFormVisible = $derived(page.route.id === '/signup' && page.error === null);

  let colorScheme = new ColorSchemeState();
  setColorScheme(colorScheme);

  $effect(() => {
    document.documentElement.dataset.colorScheme = colorScheme.resolvedScheme;
  });

  // Swap the `favicon.ico` for the higher resolution PNG logo
  // generated at build-time.
  onMount(() => {
    let link = document.getElementById('favicon');
    if (link instanceof HTMLLinkElement) {
      link.type = 'image/png';
      link.href = favicon;
    }
  });

  let pageTitle = new PageTitleState();
  setPageTitle(pageTitle);

  let searchFormContext = new SearchFormContext();
  setSearchFormContext(searchFormContext);

  let progress = new ProgressState();
  setProgressContext(progress);

  $effect(() => {
    if (navigating.complete) {
      progress.trackPromise(navigating.complete);
    }
  });

  let notifications = new NotificationsState();
  setNotifications(notifications);

  let sessionState = new SessionState(createClient({ fetch }), notifications);
  setSession(sessionState);

  // svelte-ignore state_referenced_locally
  sessionState.initialPromise = data.userPromise.then(user => sessionState.setUser(user));

  const READ_ONLY_MESSAGE =
    'crates.io is currently in read-only mode for maintenance reasons. Some functionality will be temporarily unavailable.';

  // Site metadata is only processed at app startup
  // svelte-ignore state_referenced_locally
  data.siteMetadataPromise
    .then(async response => {
      if (!response.data) return;
      let { read_only, banner_message } = response.data;

      // Check if the banner message has previously been dismissed. We do this
      // _before_ the read only check, since we want that to be displayed no
      // matter what.
      //
      // This will break with SSR. We may want to move the banner message
      // handling to always run on the client in that case, rather than having
      // to bridge cookies across both CSR and SSR.
      if (banner_message) {
        let seen = await DismissedBannerMessages.has(banner_message);
        if (seen) {
          banner_message = undefined;
        }
      }

      let message = banner_message ?? (read_only ? READ_ONLY_MESSAGE : undefined);
      if (message) {
        notifications.info(message, {
          autoClear: false,
          htmlContent: true,
          onDismiss: async () => {
            await DismissedBannerMessages.set(message);
          },
        });
      }
    })
    .catch(() => {});
</script>

<svelte:head>
  <title>{pageTitle.title}</title>
  <link rel="apple-touch-icon" href={appleTouchIcon} />
</svelte:head>

{#if !__TEST__}
  <!-- Disabled in tests to ensure stable snapshots -->
  <ProgressBar />
{/if}

<NotificationContainer position="top-right" />

<ChristmasHeader hero={isIndex}>
  <Header hero={isIndex} showLogin={!isSignupFormVisible} />
</ChristmasHeader>

<main class="main">
  <div class="inner-main width-limit">
    {@render children()}
  </div>
</main>

<ChristmasFooter />
<Footer />
<ChristmasSnow />

<style>
  .main {
    flex-grow: 1;
    display: flex;
    justify-content: center;
    width: 100%;
    position: relative;
    background-color: var(--main-bg);
    color: var(--main-color);
    box-shadow: 0 0 6px 0 var(--main-shadow-color);
  }

  .inner-main {
    --main-layout-padding: var(--space-s);

    display: flex;
    flex-direction: column;
    padding: var(--main-layout-padding);
  }
</style>
