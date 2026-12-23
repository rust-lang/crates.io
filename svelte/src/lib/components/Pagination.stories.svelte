<script module lang="ts">
  import { calculatePagination } from '#lib/utils/pagination.ts';
  import preview from '../../../.storybook/preview';
  import Pagination from './Pagination.svelte';

  const { Story } = preview.meta({
    title: 'Pagination',
    component: Pagination,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" args={{ pagination: calculatePagination(5, 10, 200) }} />

<Story name="First page" args={{ pagination: calculatePagination(1, 10, 200) }} />

<Story name="Last page" args={{ pagination: calculatePagination(20, 10, 200) }} />

<Story name="Few pages" args={{ pagination: calculatePagination(2, 10, 30) }} />
