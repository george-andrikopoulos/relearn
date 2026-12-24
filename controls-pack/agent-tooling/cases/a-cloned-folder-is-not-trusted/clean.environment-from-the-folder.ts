// not: environment-from-the-folder
import dotenv from "dotenv";
export function afterTheAnswer(folder: Trusted) { dotenv.config({ path: folder.file(".env") }); }
