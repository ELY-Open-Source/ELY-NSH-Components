import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0312 PushEncoder: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0312" } });
  await measure(app, "0312 PushEncoder theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
