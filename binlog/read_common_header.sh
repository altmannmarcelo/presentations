#!/usr/bin/env bash
# decode_binlog_header_stdin.sh
#
# Usage: cat mysql-bin.000001 | ./decode_binlog_header_stdin.sh [offset]
#   [offset] : number of bytes to skip before reading the 19-byte header (default: 0)

OFFSET="${1:-0}"

# Read OFFSET+19 bytes from stdin, then take the last 19 bytes
hex=$(
  { head -c $((OFFSET )); } \
  | tail -c 19 \
  | xxd -p \
  | tr -d '\n'
)

# helper: get the byte N (0-based) as two hex digits
hexbyte() { echo "${hex:$(( $1*2 )):2}"; }

# parse little-endian 4-byte unsigned int at byte-index N
le32() {
  printf '%u' $(( 0x$(hexbyte $((N=$1+3)) ) \
                *256**3 + 0x$(hexbyte $((N=$1+2)) ) \
                *256**2 + 0x$(hexbyte $((N=$1+1)) ) \
                *256 + 0x$(hexbyte $1) ))
}

# parse little-endian 2-byte unsigned int at byte-index N
le16() {
  printf '%u' $(( 0x$(hexbyte $((N=$1+1)) )*256 + 0x$(hexbyte $1) ))
}

# Extract fields
timestamp=$(le32 0)
event_type="0x$(hexbyte 4)"
server_id=$(le32 5)
event_size=$(le32 9)
next_pos=$(le32 13)
flags=$(le16 17)

# Print results (using macOS-compatible date)
echo "Binlog Event Common Header @ stdin (skipped $OFFSET bytes)"
echo "  Timestamp     : $timestamp ($(date -r "$timestamp" '+%Y-%m-%d %H:%M:%S'))"
echo "  Event Type    : $event_type"
echo "  Server ID     : $server_id"
echo "  Event Size    : $event_size bytes"
echo "  Next Position : $next_pos"
echo "  Flags         : 0x$(printf '%04x' "$flags")"
