# plot in a container: one static binary on an empty image (about 1 MB).
# The release workflow downloads the checksummed release binary into the build context as ./plot-linux-x86_64.
#   docker run --rm -v "$PWD":/work -w /work ghcr.io/babang1da/rattle-plot chart.plot -o chart.png
FROM scratch
LABEL org.opencontainers.image.source="https://github.com/babang1da/rattle-plot" \
      org.opencontainers.image.description="plot: charts for AI agents, one static binary, written in Rattle" \
      org.opencontainers.image.licenses="MIT" \
      io.modelcontextprotocol.server.name="io.github.babang1da/rattle-plot"
COPY plot-linux-x86_64 /plot
WORKDIR /work
ENTRYPOINT ["/plot"]
CMD ["spec"]
