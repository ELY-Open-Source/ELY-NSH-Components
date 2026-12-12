import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1715 KeyShare: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1715" } });
  await measure(app, "1715 KeyShare theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
