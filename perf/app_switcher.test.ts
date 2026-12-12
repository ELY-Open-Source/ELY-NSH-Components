import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0179 AppSwitcher: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0179" } });
  await measure(app, "0179 AppSwitcher theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
