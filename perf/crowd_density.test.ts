import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2496 CrowdDensity: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2496" } });
  await measure(app, "2496 CrowdDensity mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2496 CROWDDENSITY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
