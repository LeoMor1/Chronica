type pagesType = {
    title: string;
    content: string;
    status: string;
    listPages: string[],
    selectedPage: string;
}

export const pages = $state<pagesType>({
    title: '',
    content: '',
    status: '',
    listPages: [],
    selectedPage: ''
})