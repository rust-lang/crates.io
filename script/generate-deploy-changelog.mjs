#!/usr/bin/env node
import { execSync } from 'node:child_process';
import { createInterface } from 'node:readline/promises';

// crates.io rejects requests with the default `User-Agent` of Node.js.
const USER_AGENT = 'generate-deploy-changelog (https://github.com/rust-lang/crates.io)';

function exec(command, options = {}) {
  return execSync(command, {
    encoding: 'utf8',
    stdio: ['pipe', 'pipe', 'pipe'],
    ...options,
  });
}

function parseGitHubCompareUrl(url) {
  let compareMatch = url.match(/compare\/([a-f0-9]+)\.\.\.([a-f0-9]+)/);
  if (!compareMatch) {
    throw new Error('Invalid GitHub compare URL. Expected format: https://github.com/owner/repo/compare/hash1...hash2');
  }
  return {
    from: compareMatch[1],
    to: compareMatch[2],
  };
}

async function getDeployedSha(host) {
  let url = `https://${host}/api/v1/site_metadata`;
  let response = await fetch(url, { headers: { 'User-Agent': USER_AGENT }, signal: AbortSignal.timeout(5000) });
  if (!response.ok) {
    throw new Error(`${host} responded with HTTP ${response.status}`);
  }
  let { deployed_sha: sha } = await response.json();
  return sha;
}

// Returns the range from production to staging, or `undefined` if it is empty or unknown.
async function suggestCompareUrl() {
  try {
    let [production, staging] = await Promise.all([getDeployedSha('crates.io'), getDeployedSha('staging.crates.io')]);
    if (production !== staging) {
      let range = `${production.slice(0, 8)}...${staging.slice(0, 8)}`;
      return `https://github.com/rust-lang/crates.io/compare/${range}`;
    }
  } catch (error) {
    console.error(`Warning: Could not look up the deployed commits: ${error.message}`);
  }
}

async function askForCompareUrl() {
  let suggestion = await suggestCompareUrl();
  if (suggestion) {
    console.log('The suggested range is what staging runs on top of production.');
    console.log('Check that it matches what the Heroku pipeline will promote.\n');
  }

  let readline = createInterface({ input: process.stdin, output: process.stdout });
  try {
    let hint = suggestion ? ` [${suggestion}]` : '';
    let answer = await readline.question(`GitHub compare URL${hint}: `);
    return answer.trim() || suggestion || '';
  } finally {
    readline.close();
  }
}

function getCommits(from, to) {
  let format = '%H%x00%an%x00%s';
  let output = exec(`git log --format="${format}" ${from}..${to}`);

  return output
    .trim()
    .split('\n')
    .filter(Boolean)
    .map(line => {
      let [sha, author, message] = line.split('\u0000', 3);
      return { sha, author, message };
    });
}

function getMigrations(from, to) {
  try {
    let files = exec(`git log --name-only --format="" ${from}..${to} -- migrations/`);

    let migrationFiles = files
      .trim()
      .split('\n')
      .filter(Boolean)
      .filter(file => file.endsWith('.sql'));

    if (migrationFiles.length === 0) {
      return [];
    }

    let migrations = [];
    let migrationDirs = new Set(migrationFiles.map(file => file.split('/').slice(0, 2).join('/')));

    for (let dir of migrationDirs) {
      let upFile = `${dir}/up.sql`;
      let downFile = `${dir}/down.sql`;

      let upContent = '';
      let downContent = '';

      if (migrationFiles.includes(upFile)) {
        try {
          upContent = exec(`git show ${to}:${upFile}`);
        } catch (error) {
          console.error(`Warning: Could not read ${upFile}: ${error.message}`);
        }
      }

      if (migrationFiles.includes(downFile)) {
        try {
          downContent = exec(`git show ${to}:${downFile}`);
        } catch (error) {
          console.error(`Warning: Could not read ${downFile}: ${error.message}`);
        }
      }

      migrations.push({
        dir,
        upContent,
        downContent,
      });
    }

    return migrations;
  } catch (error) {
    console.error(`Warning: Could not retrieve migrations: ${error.message}`);
    return [];
  }
}

function formatCommits(commits) {
  return commits.map(c => `${c.sha.slice(0, 8)}\t${c.author}\t${c.message}`).join('\n');
}

function formatMigrations(migrations) {
  let output = `\n${'='.repeat(80)}\n`;
  output += `Database Migrations (${migrations.length}):\n`;
  output += '='.repeat(80);

  if (migrations.length === 0) {
    output += `\nNo database migrations`;
  }

  for (let migration of migrations) {
    output += `\n\n${migration.dir}\n`;
    output += '-'.repeat(80);

    if (migration.upContent) {
      output += '\n\nup.sql:\n';
      output += migration.upContent;
    }

    if (migration.downContent) {
      output += '\ndown.sql:\n';
      output += migration.downContent;
    }
  }

  return output;
}

function generateChangelog(commits, migrations, provider) {
  let commitList = formatCommits(commits);
  let migrationInfo = formatMigrations(migrations);

  let prompt = `You are generating a deployment changelog for crates.io based on git commit history and database migrations.

Generate a summary of the deployment in this exact style:

This deployment:
- [bullet point summarizing a key change]
- [bullet point summarizing another key change]
- updates dependencies

[Statement about database migrations and rollback safety]

Guidelines:
- Start with "This deployment:" followed by a bulleted list
- Group related commits into single bullets
- Always include "updates dependencies" as the last bullet if there are dependency updates (Renovate commits)
- Focus on user-facing changes and significant internal changes
- For the migration statement:
  - If no migrations: "It contains no database migrations and should be safe to rollback."
  - If migrations that are safe: "**It contains [describe migration], but should be safe to rollback.**"
  - If migrations need care: "**This deployment contains [describe migration]. [Explain rollback implications]**"
- Do not add a title or links, they are added automatically
- Be concise but informative
- Use present tense

Commit history:
${commitList}
${migrationInfo}

Generate only the summary, no additional explanation.`;

  try {
    let command = provider === 'codex' ? 'codex exec --sandbox read-only -' : 'claude';
    return exec(command, { input: prompt }).trim();
  } catch (error) {
    let name = provider === 'codex' ? 'Codex' : 'Claude';
    throw new Error(`Failed to generate changelog with ${name} CLI: ${error.message}`, { cause: error });
  }
}

function formatAnnouncement(changelog, url) {
  return `:rocket:  **Deploying to production**\n\n${changelog}\n\n${url}`;
}

// This avoids formatting issues when copying from the terminal and pasting into Zulip.
// `pbcopy` needs a UTF-8 locale to keep non-ASCII characters intact.
function copyToClipboard(text) {
  try {
    exec('LC_ALL=en_US.UTF-8 pbcopy', { input: text });
    console.log('\nCopied to clipboard');
  } catch (error) {
    console.error(`\nWarning: Could not copy to clipboard: ${error.message}`);
  }
}

async function main() {
  let [providerFlag, urlArg, ...extraArgs] = process.argv.slice(2);
  if (!['--claude', '--codex'].includes(providerFlag) || extraArgs.length !== 0) {
    console.error('Usage: script/generate-deploy-changelog.mjs <--claude|--codex> [github-compare-url]');
    console.error(
      'Example: script/generate-deploy-changelog.mjs --codex https://github.com/rust-lang/crates.io/compare/f4990229...3c279fb5',
    );
    process.exit(1);
  }

  try {
    let provider = providerFlag.slice(2);
    let url = urlArg ?? (await askForCompareUrl());

    let { from, to } = parseGitHubCompareUrl(url);
    let commits = getCommits(from, to);

    if (commits.length === 0) {
      console.log('No commits found in range');
      return;
    }

    let migrations = getMigrations(from, to);

    console.log(`Found ${commits.length} commit${commits.length === 1 ? '' : 's'}:\n`);
    console.log(formatCommits(commits));
    console.log(formatMigrations(migrations));

    console.log(`\n${'='.repeat(80)}`);
    console.log('Generating deployment changelog...\n');
    let changelog = generateChangelog(commits, migrations, provider);
    let announcement = formatAnnouncement(changelog, url);
    console.log(announcement);

    if (process.platform === 'darwin') {
      copyToClipboard(announcement);
    }
  } catch (error) {
    console.error(`Error: ${error.message}`);
    process.exit(1);
  }
}

await main();
