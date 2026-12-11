import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1305 SidechainRouting: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1305" } });
  await measure(app, "1305 SidechainRouting mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1305 SIDECHAINROUTING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
