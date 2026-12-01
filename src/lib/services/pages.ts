import { invoke } from '@tauri-apps/api/core';
import { pages } from '#lib/store/pages.svelte.ts';
import { commands } from '../../bindings';

export async function save() {
    await commands.savePage(pages.title, pages.content)
    await refreshList();
}

export async function load() {
    try {
        pages.content = await commands.loadPage(pages.title)
        pages.status = `« ${pages.title} » chargé !`;
    } catch (e) {
        pages.status = `Erreur : ${e}`
    }
}

export async function loadSelected() {
    pages.title = pages.selectedPage;
    pages.content = await commands.loadPage(pages.title);
}

export async function refreshList() {
    pages.listPages = await commands.listPages();
}