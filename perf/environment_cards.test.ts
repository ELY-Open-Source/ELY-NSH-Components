import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1188 EnvironmentCards: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1188" } });
  await measure(app, "1188 EnvironmentCards mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1188 ENVIRONMENTCARDS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
