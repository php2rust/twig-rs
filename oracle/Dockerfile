# The PHP oracle: the PHP version the recorded vectors come from, with
# intl and iconv for Twig's filters, and xsl for lorenzo/pinky (the XSLT
# that twig/inky-extra runs). Recording and comparison only; never
# deployed.
FROM php:8.4.27-cli-bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends libicu-dev libxslt1-dev \
    && docker-php-ext-install intl xsl \
    && rm -rf /var/lib/apt/lists/*

# /work is this repository (read-only); recorders load twig/twig from
# /work/upstream/twig/twig (scripts/fetch-upstream.sh).
WORKDIR /work
ENTRYPOINT ["php", "-d", "display_errors=stderr"]
