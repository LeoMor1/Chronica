import type { World } from "../../bindings";

export const appState = $state({
    currentWorld: null as World | null,
    selectedDir: ''
})