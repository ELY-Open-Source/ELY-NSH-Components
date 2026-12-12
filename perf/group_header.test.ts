import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1900 GroupHeader: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1900" } });
  await measure(app, "1900 GroupHeader theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
