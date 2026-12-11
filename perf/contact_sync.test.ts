import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1951 ContactSync: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1951" } });
  await measure(app, "1951 ContactSync mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1951 CONTACTSYNC");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
