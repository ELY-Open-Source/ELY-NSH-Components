import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0700 PayoutsPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0700" } });
  await measure(app, "0700 PayoutsPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
