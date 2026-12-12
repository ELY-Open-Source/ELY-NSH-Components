import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0113 Tab: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0113" } });
  await measure(app, "0113 Tab theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
