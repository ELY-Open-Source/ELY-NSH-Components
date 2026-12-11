import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1093 SsoConfiguration: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1093" } });
  await measure(app, "1093 SsoConfiguration mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1093 SSOCONFIGURATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
