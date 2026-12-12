import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1857 ChatInputBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1857" } });
  await measure(app, "1857 ChatInputBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
