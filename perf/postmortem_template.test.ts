import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1210 PostmortemTemplate: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1210" } });
  await measure(app, "1210 PostmortemTemplate theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
