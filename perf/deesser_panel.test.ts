import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1355 DeesserPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1355" } });
  await measure(app, "1355 DeesserPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1355 DEESSERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
