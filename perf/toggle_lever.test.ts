import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0311 ToggleLever: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0311" } });
  await measure(app, "0311 ToggleLever mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0311 TOGGLELEVER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
