import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1859 GifPicker: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1859" } });
  await measure(app, "1859 GifPicker theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
