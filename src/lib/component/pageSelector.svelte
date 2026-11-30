<script lang="ts">
    import { pages } from '#lib/store/pages.svelte.ts';
    import {refreshList, loadSelected} from '#lib/services/pages.ts'
</script>

<section>
    <button onclick={() => refreshList()}>Rafraîchir la liste</button>
    <select bind:value={pages.selectedPage} onchange={() => loadSelected()}>
        <option value="" disabled selected>Sélectionner une page</option>
        {#each pages.listPages as p (p)}
            <option value={p}>{p}</option>
        {/each}
    </select>
</section>