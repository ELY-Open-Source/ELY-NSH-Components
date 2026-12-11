import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1058 ProductTourStep: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1058" } });
  await measure(app, "1058 ProductTourStep mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1058 PRODUCTTOURSTEP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
