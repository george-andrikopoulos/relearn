import { type ApiError, logged } from '../../ts/guards.ts';
export const answer = (e: Error): ApiError => ({ kind: "internal", reference: logged(e, console.error) });
