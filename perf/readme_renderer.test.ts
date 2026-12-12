import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1177 ReadmeRenderer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1177" } });
  await measure(app, "1177 ReadmeRenderer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
