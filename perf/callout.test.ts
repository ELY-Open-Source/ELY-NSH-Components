import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0196 Callout: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0196" } });
  await measure(app, "0196 Callout mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0196 CALLOUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
