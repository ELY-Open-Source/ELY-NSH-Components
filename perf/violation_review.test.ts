import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2480 ViolationReview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2480" } });
  await measure(app, "2480 ViolationReview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2480 VIOLATIONREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
