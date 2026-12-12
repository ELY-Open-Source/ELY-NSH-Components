import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0864 WardRoundList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0864" } });
  await measure(app, "0864 WardRoundList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
