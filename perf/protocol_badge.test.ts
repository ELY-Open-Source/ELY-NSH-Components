import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1606 ProtocolBadge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1606" } });
  await measure(app, "1606 ProtocolBadge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1606 PROTOCOLBADGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
