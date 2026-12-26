<script lang="ts">
  import { appState } from "#lib/store/app.svelte.ts";
  import { open } from "@tauri-apps/plugin-dialog";
  import { commands, type WorldEntry } from "../../bindings";

  let world_path = $state("");
  let world_list = $state<WorldEntry[]>([]);

  async function load_worlds() {
    world_list = await commands.getWorldList();
  }

  $effect(() => {
    load_worlds();
  });
</script>

<section>
  <select bind:value={world_path} onclick={load_worlds}>
    <option value="" disabled selected>Sélectionner un monde</option>
    {#each world_list as w (w.path)}
      <option value={w.path}>{w.title}</option>
    {/each}
  </select>
</section>
