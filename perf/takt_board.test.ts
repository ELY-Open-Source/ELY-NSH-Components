import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2228 TaktBoard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2228" } });
  await measure(app, "2228 TaktBoard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2228 TAKTBOARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
