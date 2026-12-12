<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import { commands } from "../../bindings";

  // le parent décide quoi faire après création (en pratique : recharger sa liste)
  let { onCreated = () => {} }: { onCreated?: () => void } = $props();

  let title = $state("");
  let dir_path = $state<string | null>(null);
  let creating = $state(false);
  let error = $state<string | null>(null);

  async function pick_directory() {
    error = null;
    const picked = await open({
      directory: true,
      title: "Choisir le dossier du monde",
    });
    if (typeof picked === "string") {
      dir_path = picked;
    }
  }

  // prêt dès qu'il y a un titre et un dossier : recalcule tout seul
  const ready = $derived(title.trim().length > 0 && dir_path !== null);

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!ready || creating) return;

    creating = true;
    error = null;
    try {
      await commands.createWorld(dir_path!, title.trim());
      // succès : on repart d'un formulaire propre
      title = "";
      dir_path = null;
      onCreated();
    } catch (e) {
      error = String(e); // "Le monde existe déjà : /chemin..." arrive du Rust, l'affiche tel quel
    } finally {
      creating = false; // atteint dans tous les cas, succès compris
    }
  }
</script>

<form onsubmit={submit}>
  <label>
    Titre du monde
    <input
      type="text"
      placeholder="La campagne des Trois Couronnes"
      bind:value={title}
      disabled={creating}
    />
  </label>

  <label>
    Dossier du monde
    <button type="button" onclick={pick_directory} disabled={creating}>
      Parcourir...
    </button>
    {#if dir_path}
      <code>{dir_path}</code>
    {:else}
      <span>Aucun dossier choisi</span>
    {/if}
  </label>

  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}

  <button type="submit" disabled={!ready || creating}>
    {creating ? "Création..." : "Créer le monde"}
  </button>
</form>

<style>
  .error {
    color: #c0392b;
  }
</style>
