import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0235 Carousel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0235" } });
  await measure(app, "0235 Carousel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
