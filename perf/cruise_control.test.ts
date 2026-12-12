import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1624 CruiseControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1624" } });
  await measure(app, "1624 CruiseControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
