import * as React from "react"
import { downvotes, type DownvoteStat } from "../../scripts/db-bridge"
import styles from "./SettingsModal.module.css"

const WINDOW_DAYS = 30
const DAY_MS = 86_400_000

// Settings tab body: downvotes per source over a rolling window. Mounted only
// while the tab is showing, so it re-reads each time it's opened.
export function DownvoteStats(): React.ReactElement {
    const [rows, setRows] = React.useState<DownvoteStat[] | null>(null)
    const [error, setError] = React.useState<string | null>(null)

    React.useEffect(() => {
        let cancelled = false
        downvotes
            .stats(Date.now() - WINDOW_DAYS * DAY_MS)
            .then(r => {
                if (!cancelled) setRows(r)
            })
            .catch(e => {
                console.error("[DownvoteStats] load failed", e)
                if (!cancelled) setError("Couldn't load downvotes.")
            })
        return () => {
            cancelled = true
        }
    }, [])

    return (
        <div className={styles.section}>
            <span className={styles.hint}>
                Sources you downvoted from the daily digest in the last{" "}
                {WINDOW_DAYS} days. Counted on this device only.
            </span>
            {error ? (
                <div className={styles.errorMessage}>{error}</div>
            ) : rows === null ? (
                <div>Loading…</div>
            ) : rows.length === 0 ? (
                <span className={styles.hint}>No downvotes yet.</span>
            ) : (
                <div className={styles.weightList}>
                    {rows.map(r => (
                        <div key={r.sourceId} className={styles.weightRow}>
                            <span className={styles.weightName}>
                                {r.sourceName}
                            </span>
                            <span className={styles.hint}>
                                {r.groupName ?? "Ungrouped"} · {r.count}
                            </span>
                        </div>
                    ))}
                </div>
            )}
        </div>
    )
}
