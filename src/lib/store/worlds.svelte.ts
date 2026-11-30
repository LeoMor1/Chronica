type worldType = {
    root: string | null;
    title: string;
}

export const world = $state<worldType>({
    root: '',
    title: ''
})