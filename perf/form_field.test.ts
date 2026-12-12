import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0122 FormField: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0122" } });
  await measure(app, "0122 FormField theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
