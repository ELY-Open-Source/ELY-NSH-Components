import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1927 GroupCallGrid: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1927" } });
  await measure(app, "1927 GroupCallGrid theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
