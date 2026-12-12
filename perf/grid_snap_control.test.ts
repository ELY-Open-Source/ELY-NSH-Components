import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1283 GridSnapControl: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1283" } });
  await measure(app, "1283 GridSnapControl theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
