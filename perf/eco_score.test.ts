import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1573 EcoScore: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1573" } });
  await measure(app, "1573 EcoScore mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1573 ECOSCORE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
