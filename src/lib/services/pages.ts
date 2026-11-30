import { invoke } from '@tauri-apps/api/core';
import { pages } from '#lib/store/pages.svelte.ts';

export async function save() {
    await invoke('save_page', { title: pages.title, contents: pages.content });
    await refreshList();
}

export async function load() {
    try {
        pages.content = await invoke('load_page', {title: pages.title});
        pages.status = `« ${pages.title} » chargé !`;
    } catch (e) {
        pages.status = `Erreur : ${e}`
    }
}

export async function loadSelected() {
    pages.title = pages.selectedPage;
    pages.content = await invoke('load_page', { title: pages.title });
}

export async function refreshList() {
    pages.listPages = await invoke('list_pages');
}