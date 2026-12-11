import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2139 TextChatGame: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2139" } });
  await measure(app, "2139 TextChatGame mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2139 TEXTCHATGAME");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
