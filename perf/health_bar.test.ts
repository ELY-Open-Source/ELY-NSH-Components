import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2071 HealthBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2071" } });
  await measure(app, "2071 HealthBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2071 HEALTHBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
