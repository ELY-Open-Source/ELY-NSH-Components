import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0175 Toolbar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0175" } });
  await measure(app, "0175 Toolbar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
