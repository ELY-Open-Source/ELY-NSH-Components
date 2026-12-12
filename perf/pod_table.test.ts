import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1239 PodTable: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1239" } });
  await measure(app, "1239 PodTable theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
