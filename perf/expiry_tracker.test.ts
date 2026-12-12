import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0745 ExpiryTracker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0745" } });
  await measure(app, "0745 ExpiryTracker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
