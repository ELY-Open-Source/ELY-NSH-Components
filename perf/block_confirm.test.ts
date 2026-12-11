import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1944 BlockConfirm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1944" } });
  await measure(app, "1944 BlockConfirm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1944 BLOCKCONFIRM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
