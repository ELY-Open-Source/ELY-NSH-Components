import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0164 SideBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0164" } });
  await measure(app, "0164 SideBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0164 SIDEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
