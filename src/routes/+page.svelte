<script lang="ts">
    import { onMount } from 'svelte';
    import MarkdownEditor from '#lib/component/markdownEditor.svelte';
    import {refreshList} from '#lib/services/pages.ts'
    import PageSelector from '#lib/component/pageSelector.svelte';

    onMount(() => { refreshList(); });
    
</script>

<main class="container">
    <MarkdownEditor/>
    <PageSelector/>
</main>