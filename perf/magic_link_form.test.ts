import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1047 MagicLinkForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1047" } });
  await measure(app, "1047 MagicLinkForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1047 MAGICLINKFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
