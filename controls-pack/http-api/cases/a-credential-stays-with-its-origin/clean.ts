import { partner } from '../../ts/guards.ts';
export const call = (token: string): Promise<Response> => partner(new URL("https://partner.example"), token)("/x", { method: "POST" });
