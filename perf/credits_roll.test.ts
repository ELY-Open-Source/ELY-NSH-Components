import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2104 CreditsRoll: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2104" } });
  await measure(app, "2104 CreditsRoll mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2104 CREDITSROLL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
