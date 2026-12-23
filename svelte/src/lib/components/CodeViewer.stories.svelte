<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import CodeViewer from './CodeViewer.svelte';

  const { Story } = preview.meta({
    title: 'CodeViewer',
    component: CodeViewer,
    tags: ['autodocs'],
    argTypes: {
      colorScheme: { control: 'inline-radio', options: ['light', 'dark'] },
    },
    args: {
      colorScheme: 'light',
    },
  });

  const FILES = [
    {
      path: 'Cargo.toml',
      text: '[package]\nname = "example"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\nserde = "1"\nserde_json = "1"\n',
      meta: '88 B',
      cacheKey: 'cargo-toml',
    },
    {
      path: 'src/main.rs',
      text: 'fn main() {\n    println!("Hello, world!");\n}\n',
      meta: '42 B',
      cacheKey: 'main-rs',
    },
    {
      path: 'README.md',
      text: '# Example\n\nA sample crate used in the CodeViewer story.\n',
      meta: '52 B',
      cacheKey: 'readme-md',
    },
  ];
</script>

<script>
</script>

<Story name="Default" args={{ content: FILES[0] }} parameters={{ chromatic: { disableSnapshot: true } }}>
  {#snippet template(args)}
    <div class="viewer">
      <CodeViewer {...args} />
    </div>
  {/snippet}
</Story>

<!-- This is using a single Story with multiple examples to reduce the amount of snapshots generated for visual regression testing -->
<Story name="Combined" asChild>
  {#each FILES as content (content.cacheKey)}
    <div class="viewer">
      <CodeViewer {content} colorScheme="light" />
    </div>
  {/each}
</Story>

<style>
  .viewer {
    display: flex;
    height: 200px;
    margin-bottom: var(--space-m);
  }
</style>
