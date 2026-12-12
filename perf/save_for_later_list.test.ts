import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0641 SaveForLaterList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0641" } });
  await measure(app, "0641 SaveForLaterList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
