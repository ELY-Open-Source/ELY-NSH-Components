import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0116 Anchor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0116" } });
  await measure(app, "0116 Anchor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0116 ANCHOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
