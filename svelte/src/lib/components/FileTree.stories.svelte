<script module lang="ts">
  import { fn } from 'storybook/test';

  import preview from '../../../.storybook/preview';
  import FileTree from './FileTree.svelte';

  const PATHS = [
    '.cargo_vcs_info.json',
    'Cargo.toml',
    'Cargo.toml.orig',
    'Cargo.lock',
    'README.md',
    'src/lib.rs',
    'src/main.rs',
    'src/core/mod.rs',
    'src/core/de.rs',
    'src/core/ser.rs',
    'src/utils/mod.rs',
    'tests/integration.rs',
  ];

  const { Story } = preview.meta({
    title: 'FileTree',
    component: FileTree,
    tags: ['autodocs'],
    argTypes: {
      colorScheme: { control: 'inline-radio', options: ['light', 'dark'] },
    },
    args: {
      paths: PATHS,
      selectedPath: 'src/lib.rs',
      colorScheme: 'light',
      onselect: fn(),
    },
  });
</script>

<script lang="ts">
  let clickedPath = $state<string>();
</script>

<Story name="Default">
  {#snippet template(args)}
    <div class="container">
      <FileTree
        paths={args.paths}
        selectedPath={clickedPath ?? args.selectedPath}
        onselect={path => {
          args.onselect(path);
          clickedPath = path;
        }}
        colorScheme={args.colorScheme}
      />
    </div>
  {/snippet}
</Story>

<style>
  .container {
    height: 500px;
    width: 300px;
  }
</style>
