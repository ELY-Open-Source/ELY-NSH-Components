import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0188 Lightbox: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0188" } });
  await measure(app, "0188 Lightbox theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
