export type UserId = string; // want relearn/primitive-alias
export type Cents = number; // want relearn/primitive-alias
interface Row { id: string }
export type OrderId = Row['id']; // want relearn/primitive-alias
export type Note = string | undefined; // want relearn/primitive-alias
export type Plain<T extends object = object> = string; // want relearn/primitive-alias
