import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2465 CommunicationLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2465" } });
  await measure(app, "2465 CommunicationLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2465 COMMUNICATIONLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
