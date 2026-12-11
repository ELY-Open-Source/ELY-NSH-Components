import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2568 ConnectorCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2568" } });
  await measure(app, "2568 ConnectorCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2568 CONNECTORCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
