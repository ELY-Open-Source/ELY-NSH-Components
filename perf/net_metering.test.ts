import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2380 NetMetering: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2380" } });
  await measure(app, "2380 NetMetering mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2380 NETMETERING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
