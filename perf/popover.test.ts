import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0186 Popover: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0186" } });
  await measure(app, "0186 Popover theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
