import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2216 LockoutTagout: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2216" } });
  await measure(app, "2216 LockoutTagout theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
