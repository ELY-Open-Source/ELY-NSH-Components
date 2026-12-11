import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0422 AnalystRatingBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0422" } });
  await measure(app, "0422 AnalystRatingBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0422 ANALYSTRATINGBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
