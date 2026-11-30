import { world } from "#lib/store/worlds.svelte.ts";
import { open } from '@tauri-apps/plugin-dialog';

export async function selectWorld() {
    world.root = await open({
        multiple: false,
        directory: true
    })
    
}