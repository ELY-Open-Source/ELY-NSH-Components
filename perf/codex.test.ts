import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2123 Codex: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2123" } });
  await measure(app, "2123 Codex mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2123 CODEX");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
