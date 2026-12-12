<script lang="ts">
  import { onMount } from "svelte";
  import MarkdownEditor from "#lib/component/markdownEditor.svelte";
  import { refreshList } from "#lib/services/pages.ts";
  import PageSelector from "#lib/component/pageSelector.svelte";
  import WorldSelector from "#lib/component/worldSelector.svelte";
  import WorldCreator from "#lib/component/worldCreator.svelte";

  onMount(() => {
    refreshList();
  });
</script>

<main class="container">
  <MarkdownEditor />
  <PageSelector />
  <WorldSelector />
  <WorldCreator />
</main>
