<script module lang="ts">
  import preview from '../../../../.storybook/preview';
  import ErrorState from './ErrorState.svelte';

  const { Story } = preview.meta({
    title: 'Frontpage/ErrorState',
    component: ErrorState,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" args={{ isLoading: false, onRetry: () => alert('Retry clicked!') }} />

<Story name="Loading" args={{ isLoading: true }} />
