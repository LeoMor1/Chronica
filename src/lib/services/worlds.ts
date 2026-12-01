import { appState } from "#lib/store/worlds.svelte.ts";
import { open } from '@tauri-apps/plugin-dialog';
import { commands, type World } from "../../bindings";
import type { Path } from "$app/types";

export async function selectWorld(path:string) {
    let dir = await open({
        multiple: false,
        directory: true
    })
    if (path) {
        appState.currentWorld = await commands.loadWorld(path);
    }
}

export async function newWorld(path: string, world_name: string) {
    let new_world : World = {
        title: world_name,
        version: 1
    }
    if (path) {
        commands.createWorld(path, new_world)
        commands.loadWorld(path)
    }
}