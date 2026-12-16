import { useCallback, useEffect, useState } from "react";
import { usePlaidLink, type PlaidLinkOnSuccessMetadata } from "react-plaid-link";
import { createLinkToken, exchangePublicToken, finishReconnect } from "./api";

type Mode = "connect" | "reconnect";

type Props = {
  mode: Mode;
  itemId?: string;
  label: string;
  onComplete: () => void;
  onError: (message: string) => void;
};

function PlaidOpener({
  token,
  mode,
  itemId,
  onComplete,
  onError,
}: {
  token: string;
  mode: Mode;
  itemId?: string;
  onComplete: () => void;
  onError: (message: string) => void;
}) {
  const onSuccess = useCallback(
    async (publicToken: string | null, metadata: PlaidLinkOnSuccessMetadata) => {
      try {
        if (mode === "reconnect") {
          if (!itemId) throw new Error("Missing item_id for reconnect");
          await finishReconnect(itemId);
        } else {
          if (!publicToken) throw new Error("Link did not return a public_token");
          await exchangePublicToken(publicToken, metadata.institution ?? undefined);
        }
        onComplete();
      } catch (error) {
        onError(error instanceof Error ? error.message : "Plaid exchange failed");
      }
    },
    [itemId, mode, onComplete, onError],
  );

  const { open, ready } = usePlaidLink({
    token,
    onSuccess,
    onExit: (error) => {
      if (error) onError(error.display_message || error.error_message || error.error_code);
    },
  });

  useEffect(() => {
    if (ready) open();
  }, [open, ready]);

  return null;
}

export default function PlaidConnect({ mode, itemId, label, onComplete, onError }: Props) {
  const [token, setToken] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function start() {
    setBusy(true);
    try {
      const created = await createLinkToken(mode === "reconnect" ? itemId : undefined);
      setToken(created.link_token);
    } catch (error) {
      onError(error instanceof Error ? error.message : "Could not create Link token");
      setBusy(false);
    }
  }

  return (
    <>
      <button type="button" onClick={start} disabled={busy}>
        {busy ? "Opening Link…" : label}
      </button>
      {token ? (
        <PlaidOpener
          token={token}
          mode={mode}
          itemId={itemId}
          onComplete={() => {
            setToken(null);
            setBusy(false);
            onComplete();
          }}
          onError={(message) => {
            setToken(null);
            setBusy(false);
            onError(message);
          }}
        />
      ) : null}
    </>
  );
}
