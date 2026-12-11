import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2378 RatePlanCompare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2378" } });
  await measure(app, "2378 RatePlanCompare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2378 RATEPLANCOMPARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
