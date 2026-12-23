export const client = (xff: string, proxies: number) => xff.split(',').at(-proxies);
