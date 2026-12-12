import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1580 ActionPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1580" } });
  await measure(app, "1580 ActionPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
