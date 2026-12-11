import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2596 FineTuneJob: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2596" } });
  await measure(app, "2596 FineTuneJob mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2596 FINETUNEJOB");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
