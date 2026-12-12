import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1502 DimmerSlider: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1502" } });
  await measure(app, "1502 DimmerSlider theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
