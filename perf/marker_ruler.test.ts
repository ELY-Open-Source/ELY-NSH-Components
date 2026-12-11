import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1278 MarkerRuler: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1278" } });
  await measure(app, "1278 MarkerRuler mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1278 MARKERRULER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
