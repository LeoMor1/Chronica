<script lang="ts">
    import { pages } from '#lib/store/pages.svelte.ts';
    import {save, load} from '#lib/services/pages.ts'
</script>

<section>
    <input placeholder="Titre de la page" bind:value={pages.title} />
    <textarea placeholder="Contenu markdown..." bind:value={pages.content}></textarea>
    <button onclick={() => save()}>Sauvegarder</button>
    <button onclick={() => load()}>Charger</button>
    {#if pages.status}<p role="status">{pages.status}</p>{/if}
</section>
