import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0341 LoopBrace: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0341" } });
  await measure(app, "0341 LoopBrace mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0341 LOOPBRACE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
