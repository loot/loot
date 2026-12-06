FROM ghcr.io/ortham/dev-rust-mingw-gcc:master

USER root

RUN apt-get update && apt-get install -y --no-install-recommends \
    gettext \
    p7zip-full \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /opt

ARG BOOST_VERSION="1.91.0"
ARG BOOST_SUFFIX="1_91_0"
RUN curl --proto '=https' --tlsv1.3 -sSLO https://archives.boost.io/release/${BOOST_VERSION}/source/boost_${BOOST_SUFFIX}.zip \
    && echo "69c6f32fbda3c478fb310ec251e6699e5e584dbc71afb5425c2f6e98c9540a77 boost_${BOOST_SUFFIX}.zip" | sha256sum -c \
    && unzip boost_${BOOST_SUFFIX}.zip \
    && cd boost_${BOOST_SUFFIX} \
    && echo "using gcc : mingw : x86_64-w64-mingw32-g++ ;" > user-config.jam \
    && ./bootstrap.sh \
    && ./b2 install --prefix=/usr/x86_64-w64-mingw32 --user-config=./user-config.jam toolset=gcc-mingw link=static runtime-link=shared variant=release address-model=64 target-os=windows cxxflags="-std=c++17 -fPIC" --with-locale \
    && cd .. \
    && rm -rf boost_${BOOST_SUFFIX} boost_${BOOST_SUFFIX}.zip

RUN curl --proto '=https' --tlsv1.3 -sSfLO https://sourceware.org/pub/bzip2/bzip2-1.0.8.tar.gz \
    && echo "ab5a03176ee106d3f0fa90e381da478ddae405918153cca248e682cd0c4a2269 bzip2-1.0.8.tar.gz" | sha256sum -c \
    && tar -xf bzip2-1.0.8.tar.gz \
    && cd bzip2-1.0.8 \
    && make CC=x86_64-w64-mingw32-gcc libbz2.a \
    && export PREFIX=/usr/x86_64-w64-mingw32 \
    && cp -f bzlib.h $PREFIX/include \
    && cp -f libbz2.a $PREFIX/lib \
    && chmod a+r $PREFIX/include/bzlib.h $PREFIX/lib/libbz2.a \
    && cd .. \
    && rm -rf bzip2-1.0.8 bzip2-1.0.8.tar.gz

USER vscode
WORKDIR /home/vscode

RUN curl --proto '=https' --tlsv1.3 -sSfLO https://releases.astral.sh/github/uv/releases/download/0.13.5/uv-x86_64-unknown-linux-gnu.tar.gz \
    && echo "f68d291c75783122dad58ab77def0e13f3233f358731db5d6d7e8715603b928f  uv-x86_64-unknown-linux-gnu.tar.gz" | sha256sum -c \
    && mkdir -p /home/vscode/.local/bin \
    && tar -xzf uv-x86_64-unknown-linux-gnu.tar.gz -C /home/vscode/.local/bin --strip-components=1 \
    && rm uv-x86_64-unknown-linux-gnu.tar.gz

RUN curl --proto '=https' --tlsv1.3 -sSfLO https://github.com/Ortham/svg_to_ico/releases/download/1.3.1/svg_to_ico.tar.xz \
    && echo "04897b6384e7c3141c8343335b66bde3b184d7d65940980c38689b3ef4453f2f svg_to_ico.tar.xz" \
    && tar xJf svg_to_ico.tar.xz -C /home/vscode/.local/bin \
    && rm svg_to_ico.tar.xz

ARG QT_VERSION="6.11.3"
ARG AQTINSTALL_SPECIFIER="git+https://github.com/miurahr/aqtinstall.git@8c3695d4a4e1ceabf6a74dc6c79681656dc6b74b"
RUN /home/vscode/.local/bin/uv run --with ${AQTINSTALL_SPECIFIER} -- aqt install-qt windows desktop ${QT_VERSION} win64_mingw \
    && /home/vscode/.local/bin/uv run --with ${AQTINSTALL_SPECIFIER} -- aqt install-qt linux desktop ${QT_VERSION} linux_gcc_64 --archives icu qtbase \
    && sudo mkdir /opt/qt \
    && sudo mv /home/vscode/${QT_VERSION} /opt/qt/ \
    && rm aqtinstall.log

RUN curl --proto '=https' --tlsv1.3 -sSfLO https://github.com/PowerShell/PowerShell/releases/download/v7.5.4/powershell-7.5.4-linux-x64.tar.gz \
    && echo "1fd7983fe56ca9e6233f126925edb24bf6b6b33e356b69996d925c4db94e2fef powershell-7.5.4-linux-x64.tar.gz" | sha256sum -c \
    && sudo mkdir /opt/powershell-7.5.4-linux-x64 \
    && sudo tar -xf powershell-7.5.4-linux-x64.tar.gz -C /opt/powershell-7.5.4-linux-x64 \
    && sudo chmod +x /opt/powershell-7.5.4-linux-x64/pwsh \
    && rm powershell-7.5.4-linux-x64.tar.gz

# The installer exits successfully but doesn't work correctly if it's run during the image build.
RUN curl --proto '=https' --tlsv1.3 -sSfLO https://dl.winehq.org/wine/wine-mono/7.4.0/wine-mono-7.4.0-x86.msi \
    && echo "6413ff328ebbf7ec7689c648feb3546d8102ded865079d1fbf0331b14b3ab0ec wine-mono-7.4.0-x86.msi" | sha256sum -c

# Can't run the installer before a display is available.
RUN curl --proto '=https' --tlsv1.3 -sSfLO https://github.com/jrsoftware/issrc/releases/download/is-6_7_0/innosetup-6.7.0.exe \
    && echo "f45c7d68d1e660cf13877ec36738a5179ce72a33414f9959d35e99b68c52a697 innosetup-6.7.0.exe" | sha256sum -c

COPY install_inno_setup.sh /home/vscode/

# Fix GetPreferredUILanguages.shouldReturnAtLeastOneLanguage() test
ENV PATH="$PATH:/opt/powershell-7.5.4-linux-x64" \
    WINEPATH="$WINEPATH;/opt/qt/${QT_VERSION}/mingw_64/bin"
