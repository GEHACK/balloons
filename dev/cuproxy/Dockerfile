# cuproxy at the commit genix deploys. Upstream's Dockerfile expects a vendor/
# directory the repository doesn't have, hence this one.
FROM golang:1.25-alpine AS build
ADD https://github.com/GEHACK/cuproxy.git#713891c8b692fb91a16b67056ce18f416ffd037c /src
WORKDIR /src
RUN CGO_ENABLED=0 go build -ldflags="-w -s" -o /cuproxy .

FROM alpine:3
# cups-filters converts non-PDF prints; typst renders the cover sheet.
RUN apk add --no-cache cups cups-filters typst
# Fetch the cover's barcode package now, not on the first print.
RUN printf '#import "@preview/tiaoma:0.3.0": code128\n#code128("P1")\n' > /tmp/warm.typ \
    && typst compile /tmp/warm.typ /tmp/warm.pdf && rm /tmp/warm.*
COPY --from=build /cuproxy /cuproxy
ENV PPD_LOCATION=/usr/share/ppd/cupsfilters/Generic-PDF_Printer-PDF.ppd \
    CUPSFILTER_LOCATION=/usr/sbin/cupsfilter
CMD ["/cuproxy"]
