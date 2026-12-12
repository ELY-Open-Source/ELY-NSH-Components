import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1408 HslQualifier: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1408" } });
  await measure(app, "1408 HslQualifier theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
