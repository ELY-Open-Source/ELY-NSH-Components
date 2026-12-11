import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1363 MultibandCompressor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1363" } });
  await measure(app, "1363 MultibandCompressor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1363 MULTIBANDCOMPRESSOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
