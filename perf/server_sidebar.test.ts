import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1915 ServerSidebar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1915" } });
  await measure(app, "1915 ServerSidebar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1915 SERVERSIDEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
