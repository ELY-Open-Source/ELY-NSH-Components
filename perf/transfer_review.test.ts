import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0497 TransferReview: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0497" } });
  await measure(app, "0497 TransferReview theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
