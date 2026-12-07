import * as React from "react"
import styles from "./DownvoteButton.module.css"

export function ThumbDownIcon({ filled }: { filled: boolean }): React.ReactElement {
    return (
        <svg
            width="14"
            height="14"
            viewBox="0 0 16 16"
            fill={filled ? "currentColor" : "none"}
            stroke="currentColor"
            strokeWidth="1.3"
            strokeLinejoin="round"
            aria-hidden="true">
            <path d="M5 9V2.5H3a1 1 0 0 0-1 1V8a1 1 0 0 0 1 1h2l3 5c1 0 1.7-.8 1.5-1.8L9 10h3.6a1.3 1.3 0 0 0 1.3-1.5l-.8-4.8a1.5 1.5 0 0 0-1.5-1.2H5" />
        </svg>
    )
}

// The toggle shown on a digest row. Stops propagation so voting on an article
// never opens it.
export function DownvoteButton(props: {
    active: boolean
    onToggle: () => void
}): React.ReactElement {
    const label = props.active ? "Undo downvote" : "Downvote this source"
    const cls = props.active ? `${styles.btn} ${styles.active}` : styles.btn
    return (
        <button
            className={cls}
            aria-label={label}
            aria-pressed={props.active}
            title={label}
            onClick={e => {
                e.stopPropagation()
                props.onToggle()
            }}>
            <ThumbDownIcon filled={props.active} />
        </button>
    )
}
