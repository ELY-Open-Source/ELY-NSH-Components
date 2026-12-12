import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2550 TaskProgressList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2550" } });
  await measure(app, "2550 TaskProgressList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
