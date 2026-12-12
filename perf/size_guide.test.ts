import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0594 SizeGuide: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0594" } });
  await measure(app, "0594 SizeGuide theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
