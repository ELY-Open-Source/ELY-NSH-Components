import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1984 DanmakuLayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1984" } });
  await measure(app, "1984 DanmakuLayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1984 DANMAKULAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
