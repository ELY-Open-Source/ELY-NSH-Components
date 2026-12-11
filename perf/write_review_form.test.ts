import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0657 WriteReviewForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0657" } });
  await measure(app, "0657 WriteReviewForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0657 WRITEREVIEWFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
