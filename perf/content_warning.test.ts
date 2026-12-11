import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1879 ContentWarning: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1879" } });
  await measure(app, "1879 ContentWarning mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1879 CONTENTWARNING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
