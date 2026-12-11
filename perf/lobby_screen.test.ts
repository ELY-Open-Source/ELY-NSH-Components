import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2128 LobbyScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2128" } });
  await measure(app, "2128 LobbyScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2128 LOBBYSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
