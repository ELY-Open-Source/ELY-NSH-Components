import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0847 WaitingRoomScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0847" } });
  await measure(app, "0847 WaitingRoomScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0847 WAITINGROOMSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
