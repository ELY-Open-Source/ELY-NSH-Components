import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0164 SideBar: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0164" } });
  await measure(app, "0164 SideBar theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
