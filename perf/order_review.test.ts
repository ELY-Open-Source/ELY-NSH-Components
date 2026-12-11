import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0638 OrderReview: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0638" } });
  await measure(app, "0638 OrderReview mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0638 ORDERREVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
