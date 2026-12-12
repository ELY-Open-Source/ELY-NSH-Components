import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0253 ImageUploader: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0253" } });
  await measure(app, "0253 ImageUploader theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
