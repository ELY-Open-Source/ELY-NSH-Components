import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0907 ControlledSubstanceLog: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0907" } });
  await measure(app, "0907 ControlledSubstanceLog theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
