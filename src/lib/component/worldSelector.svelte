<script lang="ts">
    import { appState } from "#lib/store/worlds.svelte.ts";
    import { open } from '@tauri-apps/plugin-dialog';
    import { commands } from "../../bindings";
    import type { World } from "../../bindings";

    let world_name = ''
    let world_dir = ''

    export async function selectDir() {
        let path = await open({
            multiple: false,
            directory: true
        })
        console.log(`path : ${path}`)
        if (path) {
            appState.selectedDir = path
        }
    }

    export async function selectWorld() {
        let path = await open({
            multiple: false,
            directory: true
        })
        if (path) {
            appState.currentWorld = await commands.loadWorld(path);
            appState.selectedDir = path;
            world_name = appState.currentWorld.title
        }
    }

    export async function createWorld() {
        let new_world : World = {
            title: world_name,
            version: 1
        }
        if (world_dir) {
            commands.createWorld(world_dir, new_world)
            selectWorld()
        }
    }
</script>

<section>
    <input placeholder="nom nouveau monde" bind:value={world_name} />
    <input placeholder="nom de la dir" bind:value={appState.selectedDir} />
    <button onclick={() => selectDir()}>select Dir</button>
    <button onclick={() => createWorld()}>create world</button>
    <button onclick={() => selectWorld()}> select world </button>
    <p>world : {appState.currentWorld?.title} chargé</p>
</section>