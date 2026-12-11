import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2604 NodePalette: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2604" } });
  await measure(app, "2604 NodePalette mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2604 NODEPALETTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
