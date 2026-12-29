// Sign invoice.xml with the C++ headers, and save the result as signed.xml.
#include "fatoora/BindingError.hpp"
#include "fatoora/InvoiceSigner.hpp"
#include <fstream>
#include <iostream>
#include <iterator>
#include <stdexcept>
#include <string>
#include <utility>

// Returns the value of a result, or throws the error of the library.
template <typename Result>
auto value(Result result) {
    if (result.is_ok()) return std::move(result).ok().value();
    auto error = std::move(result).err().value();
    throw std::runtime_error("error " + std::to_string(error->code()) +
                             ": " + error->message());
}

std::string read(const char *path) {
    std::ifstream file(path, std::ios::binary);
    if (!file) throw std::runtime_error(std::string("cannot read ") + path);
    return {std::istreambuf_iterator<char>(file), {}};
}

int main() {
    try {
        // Create one signer when your program starts, and reuse it.
        auto signer = value(fatoora::InvoiceSigner::from_pem(
            read("certificate.pem"), read("private-key.pem")));
        std::string xml = value(signer->sign_xml(read("invoice.xml")));
        std::ofstream("signed.xml", std::ios::binary) << xml;
        std::cout << "Saved signed.xml\n";
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
