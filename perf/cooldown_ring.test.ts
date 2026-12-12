import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2082 CooldownRing: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2082" } });
  await measure(app, "2082 CooldownRing theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
