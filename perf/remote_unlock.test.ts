import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1711 RemoteUnlock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1711" } });
  await measure(app, "1711 RemoteUnlock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1711 REMOTEUNLOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
