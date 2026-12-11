import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0899 EPrescribeForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0899" } });
  await measure(app, "0899 EPrescribeForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0899 EPRESCRIBEFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
